//! `bgTex_c`: 7 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{BGRender, DAcPyStageFieldsS, DBg, TilemapClass};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x80082310 / 0x80082410 / 0x80082560 / 0x800826C0
// ---------------------------------------------------------------------------

/// Constructs the 0x44-byte BG tile-map object.
///
/// # Original
/// - Ghidra: `FUN_80082310` at `0x80082310` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80082310_FUN_80082310.c`
/// - observed: `FUN_8016a010()` (base constructor), then
///   `*param_1 = &DAT_8030fe40`, `FUN_8016a5e0(param_1 + 2)`,
///   `param_1[10] = 0`, `param_1[0xB] = 0`,
///   `FUN_800148f0(param_1 + 0xE)`, `return param_1`.
/// - `param_1 + 2` / `+ 0xE` are `undefined4 *`, so the byte offsets are
///   `+8` and `+0x38`.
///
/// # Arguments
/// - `tilemap`: 0x44-byte allocation made by the caller `0x80077EB0`.
///
/// # Returns
/// `tilemap`.
///
/// # Side effects
/// Writes the vtable, the embedded buffer owner at `+8`, the two array
/// pointers at `+0x28`/`+0x2C` and the three cleared dwords at `+0x38`.
///
/// # Safety
/// `tilemap` must be a writable 0x44-byte object; the base constructors must
/// be callable.
///
/// # Confidence
/// high - every call and store is observed.
pub unsafe fn bg_tilemap_construct(tilemap: usize) -> usize {
    let tilemap_class = TilemapClass::at(tilemap);
    // inferred: the class owning vtable 0x8030FE40 is the BG tile map; the
    // 0x44-byte allocation and the +0x28/+0x2C cell arrays come from the only
    // caller, 0x80077EB0.
    platform::call1(BUFFER_BASE_CTOR, tilemap as u32);
    tilemap_class.set_unk_0(BG_TILEMAP_VTABLE as u32);
    platform::call1(BUFFER_OWNER_CTOR, (tilemap + TilemapClass::OFFSET_UNK_8) as u32);
    tilemap_class.set_unk_28(0);
    tilemap_class.set_unk_2c(0);
    platform::call1(CLEAR_THREE_WORDS, (tilemap + TilemapClass::OFFSET_UNK_38) as u32);
    tilemap
}

/// Fills a BG tile map's two per-cell arrays.
///
/// The map dimensions are `width × height`; each cell is a `u16`, so both
/// arrays are `width * height * 2` bytes. A negative fill value means "leave
/// this array unallocated" and sets the corresponding flag bit; otherwise the
/// array is allocated through the caller's allocator vtable, zeroed with
/// `memset`, and the flag is cleared.
///
/// # Original
/// - Ghidra: `FUN_80082410` at `0x80082410` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80082410_FUN_80082410.c`
/// - observed: stores `(u16)r4 → +0x24`, `arg3 → +0x26`, `arg9 → +0x34`,
///   `(i16)arg4 → +0x30`, `(i16)arg5 → +0x32`;
///   `FUN_8016a690(this+8, arg8, 0x20)`;
///   `FUN_80164fd0(this, this+8, 0)`; `bytes = arg4*arg5*2`;
///   for `arg6 < 0` → `FUN_8016a0f0(this,6,1)`, else allocate via
///   `(*[arg8+0x14])(arg8,bytes,4)` → `+0x28`, `FUN_800046b4(p,0,bytes)`,
///   `FUN_8016a0f0(this,6,0)`; the same for `arg7` with flag `7` and `+0x2C`;
///   finally `FUN_8016a2a0(this,arg6,arg7)`.
/// - The second argument is printed as `extraout_r4` because the prologue
///   helper hides `r4`; it is the `u16` stored at `+0x24`.
///
/// # Arguments
/// - `tilemap`: BG tile-map object.
/// - `a2`, `a3`: two `u16` identifiers stored at `+0x24`/`+0x26`.
/// - `width`, `height`: signed cell counts stored as `i16` at
///   `+0x30`/`+0x32`.
/// - `fill_a`, `fill_b`: fill byte for each array; negative leaves the array
///   null and raises the corresponding flag.
/// - `allocator`: allocator object with a virtual `allocate(size, align)` at
///   `+0x14`; the only caller passes `&DAT_80377C48`.
/// - `a9`: `u16` stored at `+0x34`.
///
/// # Returns
/// Always `1` (`r3 = 1`).
///
/// # Side effects
/// Allocates and zeroes up to two arrays, calls the buffer-owner and flag
/// helpers, and writes seven fields.
///
/// # Safety
/// `tilemap` must be a constructed tile map; `allocator` must be a valid
/// allocator object; the virtual slot must be callable.
///
/// # Confidence
/// high - verified against `0x80082410..0x80082560` disassembly (including the
/// vtable dereference at `*allocator + 0x14`, the stack `u16` at `r1+0x2A`,
/// and the `li r3, 1` return).
#[allow(clippy::too_many_arguments)]
pub unsafe fn bg_tilemap_init(
    tilemap: usize,
    a2: u16,
    a3: u16,
    width: i32,
    height: i32,
    fill_a: i32,
    fill_b: i32,
    allocator: usize,
    a9: u16,
) -> u32 {
    let tilemap_class = TilemapClass::at(tilemap);
    tilemap_class.set_unk_24(a2);
    tilemap_class.set_unk_26(a3);
    tilemap_class.set_unk_34(a9);
    tilemap_class.set_unk_30(width as u16);
    tilemap_class.set_unk_32(height as u16);
    platform::call3(
        BUFFER_ATTACH,
        (tilemap + TilemapClass::OFFSET_UNK_8) as u32,
        allocator as u32,
        0x20,
    );
    platform::call3(
        TILEMAP_CREATE_BUFFER,
        tilemap as u32,
        (tilemap + TilemapClass::OFFSET_UNK_8) as u32,
        0,
    );
    let bytes = width.wrapping_mul(height).wrapping_mul(2) as u32;
    let fill_a = if fill_a < 0 {
        platform::call3(TILEMAP_SET_FLAG, tilemap as u32, 6, 1);
        0
    } else {
        let vtable = SVtableObjectS::at(allocator as usize).vtable() as usize;
        let allocate = read_u32(vtable + 0x14) as usize;
        let array = platform::call3(allocate, allocator as u32, bytes, 4);
        tilemap_class.set_unk_28(array);
        platform::call3(MEMSET_WRAPPER, array, 0, bytes);
        platform::call3(TILEMAP_SET_FLAG, tilemap as u32, 6, 0);
        fill_a
    };
    let fill_b = if fill_b < 0 {
        platform::call3(TILEMAP_SET_FLAG, tilemap as u32, 7, 1);
        0
    } else {
        let vtable = SVtableObjectS::at(allocator as usize).vtable() as usize;
        let allocate = read_u32(vtable + 0x14) as usize;
        let array = platform::call3(allocate, allocator as u32, bytes, 4);
        tilemap_class.set_unk_2c(array);
        platform::call3(MEMSET_WRAPPER, array, 0, bytes);
        platform::call3(TILEMAP_SET_FLAG, tilemap as u32, 7, 0);
        fill_b
    };
    platform::call3(TILEMAP_APPLY_FILLS, tilemap as u32, fill_a as u32, fill_b as u32);
    1
}

/// Releases a BG tile map's arrays when it no longer uses the current heap.
///
/// # Original
/// - Ghidra: `FUN_80082560` at `0x80082560` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80082560_FUN_80082560.c`
/// - observed: `iVar1 = FUN_8016a5d0();` then, when
///   `[tilemap+0x1C] != iVar1`, free `+0x28` and `+0x2C` (each via
///   `FUN_802b8f70(ptr,0)` and store `0`), then `FUN_8016a090(tilemap)`.
///
/// # Arguments
/// - `tilemap`: BG tile-map object.
///
/// # Side effects
/// Frees up to two arrays and detaches the buffer owner.
///
/// # Safety
/// The two pointers must be null or allocator-owned; the helper calls must be
/// valid.
///
/// # Confidence
/// high - every call and null test is observed.
pub unsafe fn bg_tilemap_release(tilemap: usize) {
    let heap_id = call0_ret(TILEMAP_HEAP_ID);
    if TilemapClass::at(tilemap).unk_1c() == heap_id {
        return;
    }
    for offset in [TilemapClass::OFFSET_UNK_28, TilemapClass::OFFSET_UNK_2C] {
        let pointer = crate::game::layouts::TilemapClass::at(tilemap as usize).unk_0_x1(offset);
        if pointer != 0 {
            platform::call2(DELETE_IMPL, pointer, 0);
            crate::game::layouts::TilemapClass::at(tilemap as usize).set_unk_0_x1(offset, 0);
        }
    }
    platform::call1(BUFFER_OWNER_RELEASE, tilemap as u32);
}

/// Writes one cell of a BG tile map.
///
/// # Original
/// - Ghidra: `FUN_800826c0` at `0x800826C0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800826c0_FUN_800826c0.c`
/// - observed: `*(u16 *)([tilemap+0x28] + (x + y*(u16)[tilemap+0x30])*2)
///   = value;` - the row stride is the `u16` at `+0x30`.
///
/// # Arguments
/// - `tilemap`: BG tile-map object.
/// - `x`, `y`: signed cell coordinates (no bounds check in the original).
/// - `value`: tile value.
///
/// # Side effects
/// Writes two bytes through the array pointer at `+0x28`.
///
/// # Safety
/// `+0x28` must point at a `width*height` `u16` array and `(x,y)` must be in
/// range; the original computes a raw index.
///
/// # Confidence
/// high - single expression, all operands observed.
pub unsafe fn bg_tilemap_set(tilemap: usize, x: i32, y: i32, value: u16) {
    let tilemap_class = TilemapClass::at(tilemap);
    let data = tilemap_class.unk_28() as usize;
    let width = tilemap_class.unk_30() as u32;
    // observed: the original mixes signed x/y with an unsigned row stride, so
    // the index is a wrapping 32-bit value before it is used as a byte offset.
    let index = (x as u32).wrapping_add((y as u32).wrapping_mul(width));
    crate::game::layouts::RecBgTilemapSetData::at(data as usize).set_unk_0(index as usize, value);
}

// ---------------------------------------------------------------------------
// 0x800826E0
// ---------------------------------------------------------------------------

/// Returns the camera's current x/z wrap limits as two floats.
///
/// In game mode `0` the x limit is the camera x minus [`F_CAMERA_MARGIN`]
/// (`16.0f`); otherwise it is the camera x unchanged. The z limit is the
/// camera z plus the same margin in both modes.
///
/// # Original
/// - Ghidra: `FUN_800826e0` at `0x800826E0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800826e0_FUN_800826e0.c`
/// - observed: `if ([r13-0x5478] == 0) local_8 = [camera+0x8FE64] -
///   [r2-0x71D0]; else local_8 = [camera+0x8FE64];` then
///   `return CONCAT44(local_8, [r2-0x71D0] + [camera+0x8FE6C]);`.
/// - The result is a two-word aggregate in `r3:r4`, not an integer.
///
/// # Returns
/// `[x_limit, z_limit]`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The camera owner at [`G_CAMERA_OWNER`] must be readable.
///
/// # Confidence
/// medium - arithmetic and packing are observed; the role "wrap limits" is
/// inferred from the callers in `0x80082740`.
pub unsafe fn bg_scene_camera_limits() -> [f32;
 2] {
    // inferred: the r3:r4 pair is consumed as x/z wrap limits by 0x80082740.
    let camera = read_u32(G_CAMERA_OWNER) as usize;
    let margin = read_f32(F_CAMERA_MARGIN);
    let x = if read_u32(G_GAME_MODE) == 0 {
        DBg::at(camera as usize).area_left() - margin
    } else {
        DBg::at(camera as usize).area_left()
    };
    let z = margin + DBg::at(camera as usize).area_top();
    [x, z]
}

// ---------------------------------------------------------------------------
// 0x80083380
// ---------------------------------------------------------------------------

/// Writes one tile cell addressed by absolute tile coordinates.
///
/// The tile map keeps its origin at `+0x24`/`+0x26`. The coordinate is made
/// relative to that origin, bounds-checked against the width/height at
/// `+0x30`/`+0x32`, and the cell is written through the `+0x28` array. The
/// previous value is returned, or `0xFFFF` when the coordinate is outside.
///
/// # Original
/// - Ghidra: `FUN_80083380` at `0x80083380` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083380_FUN_80083380.c`
/// - observed: `uVar4 = x - *(u16*)(map+0x24)`, `uVar5 = y - *(u16*)(map+0x26)`;
///   the bounds are `uVar4 < *(u16*)(map+0x30)` and
///   `uVar5 < *(u16*)(map+0x32)`; the address is
///   `[map+0x28] + width*uVar5*2 + uVar4*2`.
///
/// # Arguments
/// - `tilemap`: 0x44-byte BG tile-map object built by [`bg_tilemap_construct`].
/// - `x`, `y`: absolute tile coordinates (the map origin is added internally).
/// - `value`: `u16` cell value to store.
///
/// # Returns
/// The value that was in the cell, or `0xFFFF` when out of bounds.
///
/// # Side effects
/// Writes one `u16` into the `+0x28` array.
///
/// # Safety
/// `tilemap` must be a live tile map; the coordinate subtraction is unsigned
/// and wraps exactly as the original's `uint` arithmetic.
///
/// # Confidence
/// high - every load, store and comparison is observed. The difference from
/// [`bg_tilemap_set`] is that this variant takes absolute coordinates and
/// returns the old cell value.
pub unsafe fn bg_tilemap_set_at(tilemap: usize, x: u32, y: u32, value: u16) -> u16 {
    let tilemap_class = TilemapClass::at(tilemap);
    let dx = x.wrapping_sub(tilemap_class.unk_24() as u32);
    let dy = y.wrapping_sub(tilemap_class.unk_26() as u32);
    let width = tilemap_class.unk_30() as u32;
    let height = tilemap_class.unk_32() as u32;
    if dx < width && dy < height {
        let data = tilemap_class.unk_28() as usize;
        let cell = data + (width * dy) as usize * 2 + dx as usize * 2;
        let previous = read_u16(cell);
        write_u16(cell, value);
        previous
    } else {
        0xffff
    }
}

// ---------------------------------------------------------------------------
// 0x80082740
// ---------------------------------------------------------------------------

/// Draws one clamped rectangle of the BG scene's tile window.
///
/// The function converts the camera rectangle into tile indices, clamps them to
/// the record's `u16` extents at `+0x30`/`+0x32`, and then runs the two draw
/// passes [`bg_scene_layer_draw_tile_window`] and [`scene_effect_list_draw_into_layer_matrix`] twice: once for the main layer and
/// once for the second layer, gated on the render context's `+0x54` byte and on
/// the record's `+0x34` mode word.
///
/// # Original
/// - Ghidra: `FUN_80082740` at `0x80082740` (1176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80082740_FUN_80082740.c`
/// - observed: `uVar21 = FUN_802dcd5c();` (the `r3`/`r4` save pair), the
///   `0x8FE9C` divisor test, the two `FUN_802dcc4c` conversions, the two
///   `FUN_800826e0(record)` calls, the `0x43300000` fixups around
///   `r2-0x71B8`, the `0x802EF968` colour block and the two
///   `FUN_80082be0`/`FUN_80082ed0` pairs.
/// - Removed: the modelled `_restgpr_21` epilogue call (`0x802DCDA8`).
///   it only restores registers.
///
/// # Arguments
/// - `record`: the BG scene record; `+0x30`/`+0x32` are the tile extents,
///   `+0x34`/`+0x36` the layer mode and its flag.
/// - `tiles`: base of the tile-id table the draw passes index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Draws through `0x801Cxxxx`, submits two GX state changes, clears `+0x36`.
///
/// # Safety
/// The camera owner (`r13-0x58B0`), the scene (`r13-0x5880`), the player record
/// (`r13-0x5678`) and the render context (`r13-0x5870`) must all be live, and
/// `tiles` must address `extent_x * extent_y` `u16` cells.
///
/// # Confidence
/// medium - the arithmetic, masks and call order are literal; the two arguments
/// are read from the save pair, and the dead `2^52` stack words and the unused
/// `uStack_8C` are not reproduced.
pub unsafe fn bg_tex_draw_buffer(record: usize, tiles: usize) {
    let tilemap_class = TilemapClass::at(record);
    let camera = read_u32(G_CAMERA_OWNER) as usize;
    let scene = read_u32(G_BG_SCENE) as usize;
    let player = read_u32(W108_G_PLAYER) as usize;
    let mut divisor = DBg::at(camera as usize).zoom_rate() as f64;
    if read_f32(W108_F_ZERO) < DBg::at(camera as usize).unk_8fe9c()
        && DBg::at(camera as usize).unk_8fe9c() < read_f32(W108_F_ONE)
    {
        divisor = read_f32(W108_F_HALF) as f64;
    }
    let x_probe =
        (read_f32(W108_F_N0999) + (read_f32(W108_F_28) as f64 / divisor) as f32) as f64;
    let z_probe =
        (read_f32(W108_F_N0999) + (read_f32(W108_F_16) as f64 / divisor) as f32) as f64;
    // observed 0x800827C8/0x800827E0: `__cvt_fp2unsigned` returns in r3.
    let fp2unsigned = crate::platform::guest_fn!(W108_CALL_802DCC4C, fn(f64) -> u32);
    let span_x = fp2unsigned(x_probe) as i32;
    let span_z = fp2unsigned(z_probe) as i32;
    let mut columns = (span_x + 2) as u32;
    if (tilemap_class.unk_30() as u32) < columns {
        columns = tilemap_class.unk_30() as u32;
    }
    let mut rows = (span_z + 2) as u32;
    if (tilemap_class.unk_32() as u32) < rows {
        rows = tilemap_class.unk_32() as u32;
    }
    platform::call1(W108_CALL_800826E0, record as u32);
    platform::call1(W108_CALL_800826E0, record as u32);
    let scale = read_f32(W108_F_M16);
    let cell_x = (DBg::at(camera as usize).area_left() / scale) as i32;
    // observed 0x80082868 `fctiwz` + 0x80082884 `xoris r3,r3,0x8000`: a signed
    // int32, like cell_x on the line above.
    let cell_z = (DBg::at(camera as usize).area_top() / scale) as i32;
    let world_x = (DBg::at(scene as usize).unk_38() + DAcPyStageFieldsS::at(player).unk_28()) as f64;
    let world_z = (DBg::at(scene as usize).unk_3c() + DAcPyStageFieldsS::at(player).unk_2c()) as f64;
    // observed: `CONCAT44(0x43300000, word ^ 0x80000000) - (2^52 + 2^31)`.
    let base_x = (scale * (cell_x as f32)) as f64;
    let base_z = (scale * (cell_z as f32)) as f64;
    let mut x;
    if read_u32(G_GAME_MODE) == 0 {
        x = (((world_x - base_x) as f32) * read_f32(W108_F_1_16)) as u32;
        if (x as i32) < 0 {
            x = 0;
        }
    } else {
        x = ((((read_f32(W108_F_65536) + (world_x - base_x) as f32)
            * read_f32(W108_F_1_16)) as i32)
            .wrapping_sub(0x1000)) as u32;
    }
    let mut z = (((world_z - base_z) as f32).abs() * read_f32(W108_F_1_16)) as u32;
    if (z as i32) < 0 {
        z = 0;
    } else {
        let remain = (tilemap_class.unk_32() as u32).wrapping_sub(rows);
        if remain < z {
            z = remain;
        }
    }
    let step;
    if read_u32(G_GAME_MODE) == 0 {
        step = read_f32(W108_F_16) * ((x.wrapping_sub(1) as i32) as f32);
    } else {
        step = read_f32(W108_F_16) * ((x as i32) as f32);
    }
    let draw_x = ((world_x - base_x) as f32) - step;
    let z_span = (z.wrapping_sub(1) as i32) as f32;
    let draw_z = (((world_z - base_z) as f32) - DBg::at(scene as usize).unk_44())
        + read_f32(W108_F_16) * z_span;
    let half = read_f32(W108_F_HALF);
    let mut block = crate::platform::GuestLocal::new( [0u32; 12]);
    block[0] = read_u32(W108_TBL_COLOURS);
    block[1] = crate::game::layouts::GlbW108TblColoursAt802ef968::at(W108_TBL_COLOURS as usize).unk_4();
    block[2] = crate::game::layouts::GlbW108TblColoursAt802ef968::at(W108_TBL_COLOURS as usize).unk_8();
    block[3] = ((half as f64 * -(DBg::at(scene as usize).unk_40() as f64)) as f32).to_bits();
    block[4] = crate::game::layouts::GlbW108TblColoursAt802ef968::at(W108_TBL_COLOURS as usize).unk_10();
    block[5] = crate::game::layouts::GlbW108TblColoursAt802ef968::at(W108_TBL_COLOURS as usize).unk_14();
    block[6] = crate::game::layouts::GlbW108TblColoursAt802ef968::at(W108_TBL_COLOURS as usize).unk_18();
    block[7] = ((half as f64 * -(DBg::at(scene as usize).unk_44() as f64)) as f32).to_bits();
    block[8] = crate::game::layouts::GlbW108TblColoursAt802ef968::at(W108_TBL_COLOURS as usize).unk_20();
    block[9] = crate::game::layouts::GlbW108TblColoursAt802ef968::at(W108_TBL_COLOURS as usize).unk_24();
    block[10] = crate::game::layouts::GlbW108TblColoursAt802ef968::at(W108_TBL_COLOURS as usize).unk_28();
    block[11] = crate::game::layouts::GlbW108TblColoursAt802ef968::at(W108_TBL_COLOURS as usize).unk_2c();
    let block_ptr = block.as_mut_ptr() as u32;
    w108_call_2f64_u32(W108_CALL_801C9A60, half as f64, z_span as f64, 0x1b);
    let render = read_u32(W108_G_RENDER) as usize;
    platform::call4(W108_CALL_8010A9B0, BGRender::at(render as usize).unk_24(), 0, 0, 1);
    if tilemap_class.unk_34() == 2 {
        if tilemap_class.unk_36() == 0 {
            platform::call1(W108_CALL_801C8E40, 0);
        } else {
            platform::call1(W108_CALL_801C8E40, 1);
        }
        platform::call1(W108_CALL_801C8E10, 1);
    }
    w108_call_2f64_9u(
        W108_CALL_80082BE0,
        draw_x as f64,
        draw_z as f64,
        record as u32,
        1,
        0,
        block_ptr,
        columns,
        rows,
        tiles as u32,
        x,
        z,
    );
    w108_call_2f64_3u(
        W108_CALL_80082ED0,
        world_x,
        world_z,
        record as u32,
        1,
        block_ptr,
    );
    if BGRender::at(render as usize).unk_54() != 0 && tilemap_class.unk_34() == 0 {
        platform::call4(W108_CALL_8010A9B0, BGRender::at(render as usize).unk_24(), 0, 0, 0);
        if tilemap_class.unk_34() == 2 && tilemap_class.unk_36() != 0 {
            platform::call1(W108_CALL_801C8E40, 1);
        }
        w108_call_2f64_9u(
            W108_CALL_80082BE0,
            draw_x as f64,
            draw_z as f64,
            record as u32,
            0,
            1,
            block_ptr,
            columns,
            rows,
            tiles as u32,
            x,
            z,
        );
        w108_call_2f64_3u(
            W108_CALL_80082ED0,
            world_x,
            world_z,
            record as u32,
            0,
            block_ptr,
        );
    }
    platform::call0(W108_CALL_8010AA30);
    platform::call1(W108_CALL_801C9A60, 0);
    platform::call1(W108_CALL_801C8110, 0);
    platform::call1(W108_CALL_801C8130, 0);
    platform::call1(W108_CALL_801C8130, 1);
    tilemap_class.set_unk_36(0);
}
