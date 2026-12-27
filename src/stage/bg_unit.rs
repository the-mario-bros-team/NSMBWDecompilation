//! `dBgUnit_c`: the tile grid of one layer of one course area.
//!
//! A grid is a table of 256x256 pixel blocks ([`DBgUnit`], `block_table`), each
//! pointing at a buffer of 16x16 tile numbers. [`bg_unit_model_create`] builds
//! one, [`bg_unit_model_tile_at`] finds a tile in it, and
//! [`bg_unit_tile_layer_upload`] expands the area's object list into it.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::SBgPseudoModelDescS;
use crate::game::layouts::{DBgUnit, SBgCheckCellS, SStageObjectS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x80083560
// ---------------------------------------------------------------------------

/// Creates a BG-unit model, or refreshes an existing one.
///
/// A null `model_or_null` allocates `0xC2C` bytes from `allocator`, installs
/// [`BG_UNIT_MODEL_VTABLE`] and records the unit (`+0xC1C`), stage (`+0xC20`)
/// and a null heap slot (`+0xC24`). It then asks the allocator's virtual slot
/// `+0x28` for a size, reserves that size minus `0x100` bytes through
/// `RES_LOAD`, binds the result to the model, rebuilds
/// the display lists, fetches the bgdat layer through
/// [`crate::resource::course::bg_layer_data`], uploads it, and restores the
/// saved root heap.
///
/// # Original
/// - Ghidra: `FUN_80083560` at `0x80083560` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083560_FUN_80083560.c`
/// - observed: `FUN_802b9240(0xc2c,param_2,4)`; stores at dwords `0x307`/`0x308`
///   (`+0xC1C`/`+0xC20`); virtual call `(**(code**)(*param_2 + 0x28))(param_2,4)`;
///   `FUN_8016e630(size - 0x100, param_2, 0, 0x20, 0)`; then
///   `FUN_80083ad0`, `FUN_80083870`, `FUN_800818b0`, `FUN_80083d00` and
///   `thunk_FUN_8016e980`.
///
/// # Arguments
/// - `model_or_null`: existing model to refresh, or `0` to allocate one.
/// - `allocator`: heap/allocator object; its vtable slot `+0x28` returns the
///   resource size for alignment `4`.
/// - `area`: course area 0..=3 stored at `+0xC20`.
/// - `layer`: layer 0..=2 stored at `+0xC1C`.
///
/// # Returns
/// The model pointer (the original returns `r3`), or `0` when allocation
/// failed.
///
/// # Side effects
/// Allocates memory, loads a resource, and calls the rebuild/upload helpers.
///
/// # Safety
/// `allocator` must be a readable object whose vtable slot `+0x28` is a valid
/// function; `model_or_null` must be null or a live model. When the existing
/// model path is taken, the resource word passed to
/// [`bg_unit_model_bind_heap`] is `0`, exactly as printed.
///
/// # Confidence
/// medium - the allocation and field stores are observed; the roles of
/// `allocator`, the `-0x100` size adjustment and the upload call are inferred
/// from the call shape. The two large helpers remain calls by address.
pub unsafe fn bg_unit_model_create(
    model_or_null: usize,
    allocator: usize,
    area: u32,
    layer: u32,
) -> usize {
    let mut model = model_or_null;
    let mut resource = 0u32;
    if model == 0 {
        model = platform::call3(NEW, 0xc2c, allocator as u32, 4) as usize;
        if model != 0 {
            let unit_model = DBgUnit::at(model);
            write_u32(model + DBgUnit::OFFSET_VPTR, BG_UNIT_MODEL_VTABLE as u32);
            unit_model.set_layer(layer);
 // inferred: unit slot
            unit_model.set_area(area);
 // inferred: stage slot
            unit_model.set_heap(0);
 // inferred: bound heap/resource
        }
        // observed: the original still runs the allocator query when the
        // 0xC2C-byte allocation failed.
        let vtable = SVtableObjectS::at(allocator as usize).vtable() as usize;
        let size_slot = read_u32(vtable + 0x28) as usize;
        let size = platform::call2(size_slot, allocator as u32, 4);
        resource = platform::call5(
            RES_LOAD,
            size.wrapping_sub(0x100),
            allocator as u32,
            0,
            0x20,
            0,
        );
    }
    bg_unit_model_bind_heap(model, resource);
    platform::call1(BG_UNIT_MODEL_REBUILD, model as u32);
    let objects = crate::resource::course::bg_layer_data(
        read_u32(G_BG_MANAGER) as usize,
        area,
        layer,
    );
    platform::call2(BG_UNIT_MODEL_UPLOAD, model as u32, objects);
    platform::call1(HEAP_RESTORE, model as u32);
    model
}

// ---------------------------------------------------------------------------
// 0x80083660
// ---------------------------------------------------------------------------

/// Clears the BG-unit model's per-tile id table and its pointer area.
///
/// The first loop zeroes 64 rows of 32 bytes at `+0x408` (the 0x800-byte
/// per-tile table that [`bg_unit_model_tile_index`] and
/// [`bg_unit_model_alloc_palette`] index). The second loop zeroes dwords `+4`
/// through `+0x400` in eight 0x80-byte blocks, then the dword at `+0x404`
/// (together covering `+4..+0x407`), and finally the `u16` palette count at
/// `+0xC08`.
///
/// # Original
/// - Ghidra: `FUN_80083660` at `0x80083660` (360 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083660_FUN_80083660.c`
/// - observed: loop 1 runs `iVar4 = 0x40` times, writing bytes
///   `+0x408..+0x427` and stepping `iVar2` by `0x20`; loop 2 runs eight times,
///   clearing `puVar1[1..0x1F]`, advancing `0x20` dwords, clearing `*puVar1`;
///   then `param_1[0x101] = 0` and `*(u16*)(param_1 + 0x302) = 0`.
///
/// # Arguments
/// - `model`: BG-unit model (0xC2C bytes).
///
/// # Side effects
/// Clears the model body from `+4` through `+0xC09` (pointer area, the
/// 0x800-byte tile table and the palette count). The vtable at `+0` and the
/// tail `+0xC0A..+0xC2B` are deliberately left untouched, matching the
/// original.
///
/// # Safety
/// `model` must be a writable 0xC2C-byte model.
///
/// # Confidence
/// high - the two loops and their strides are explicit in the evidence.
pub unsafe fn bg_unit_model_clear(model: usize) {
    let table = model + DBgUnit::OFFSET_BLOCK_TABLE;
    // observed: 64 rows x 32 bytes at +0x408.
    for row in 0..0x40usize {
        for byte in 0..0x20usize {
            crate::game::layouts::RecBgUnitModelClearTable::at(table as usize).unk_0(row).set_unk_0(byte, 0);
        }
    }
    // observed: eight blocks of 0x80 bytes plus the first dword of the next
    // block; this clears dwords +4..+0x400, including the duplicated boundary
    // dwords at +0x80, +0x100, ... .
    let mut cursor = model;
    for _block in 0..8usize {
        for dword in 1..0x20usize {
            crate::game::layouts::RecBgUnitModelClearCursor::at(cursor as usize).set_unk_0(dword, 0);
        }
        cursor += 0x80;
        write_u32(cursor, 0);
    }
    DBgUnit::at(model).set_unk_404(0);
    DBgUnit::at(model).set_buffer_count(0);
 // palette-block count
}

// ---------------------------------------------------------------------------
// 0x800837D0
// ---------------------------------------------------------------------------

/// Allocates and fills one palette block for a tile slot.
///
/// The slot's offset in the `+0x408` table is stamped with the current palette
/// count (low byte), a 0x200-byte block is allocated, and all 256 `u16` entries
/// are filled from [`PALETTE_FILL_TABLE`] entry `10`. The block pointer is
/// stored in the pointer array at `+4`, and the count at `+0xC08` grows by one.
///
/// # Original
/// - Ghidra: `FUN_800837d0` at `0x800837D0` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800837d0_FUN_800837d0.c`
/// - observed: `*(char*)(model+slot+0x408) = (char)*(u16*)(model+0xC08);`
///   `FUN_802b9250(0x200)`; 0x100 iterations of `FUN_80083490(10)`;
///   `*(u16**)(model + count*4 + 4) = block;` and count `+= 1`.
///
/// # Arguments
/// - `model`: BG-unit model.
/// - `slot`: byte index into the `+0x408` table (the caller passes a value
///   derived from the tile coordinate).
///
/// # Returns
/// Nothing; the allocated block is stored in the model.
///
/// # Side effects
/// Allocates 0x200 bytes, fills it, writes one byte at `+0x408+slot`, one
/// pointer at `+4+count*4`, and increments `+0xC08`.
///
/// # Safety
/// `model` must be writable; `slot` must land inside the 0x800-byte table and
/// `count` must be below the pointer-array capacity.
///
/// # Confidence
/// high - the allocation, fill and two stores are all observed. The palette
/// value is static (all 256 entries get table index `10`).
pub unsafe fn bg_unit_model_alloc_palette(model: usize, slot: i32) {
    let unit_model = DBgUnit::at(model);
    let count = unit_model.buffer_count() as usize;
    write_u8(model + DBgUnit::OFFSET_BLOCK_TABLE + slot as usize, count as u8);
    let block = platform::call1(NEW_ALIGN4, 0x200) as usize;
    for index in 0..0x100usize {
        // observed: the fill value comes from the static table at
        // PALETTE_FILL_TABLE + 10*2.
        let value = platform::call1(PALETTE_ENTRY, 10) as u16;
        crate::game::layouts::RecBgUnitModelAllocPaletteBlock::at(block as usize).set_unk_0(index, value);
    }
    crate::game::layouts::RecBgUnitModelAllocPaletteModel::at(model as usize).set_buffers(count, block as u32);
    unit_model.set_buffer_count(count as u16 + 1);
}

// ---------------------------------------------------------------------------
// 0x80083AD0
// ---------------------------------------------------------------------------

/// Binds a heap/resource buffer to a BG-unit model.
///
/// If the model has no buffer yet (`+0xC24 == 0`) the argument is stored
/// directly. Otherwise the previous buffer is destroyed through
/// [`HEAP_DESTROY`]. In both cases the root heap is saved
/// ([`HEAP_SAVE_ROOT`]) and then swapped to the model's buffer
/// ([`HEAP_SWAP_ROOT`]); the caller restores it later with
/// [`HEAP_RESTORE`].
///
/// # Original
/// - Ghidra: `FUN_80083ad0` at `0x80083AD0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083ad0_FUN_80083ad0.c`
/// - observed: `if ([this+0xC24] == 0) [this+0xC24] = param_2; else
///   FUN_802b99c0([this+0xC24],3);` then `FUN_8016e970();` and
///   `thunk_FUN_802b9170([this+0xC24]);`.
///
/// # Arguments
/// - `model`: BG-unit model.
/// - `heap`: buffer/heap to bind; `0` is valid on the refresh path.
///
/// # Side effects
/// May destroy the previous buffer and changes the global root heap slot.
///
/// # Safety
/// `model` must be writable; `heap` must be null or a heap object.
///
/// # Confidence
/// high - the branch and three calls are observed. The meaning "buffer/heap" is
/// inferred from the swap with the root heap at `r13-0x4870`.
pub unsafe fn bg_unit_model_bind_heap(model: usize, heap: u32) {
    let unit_model = DBgUnit::at(model);
    if unit_model.heap() == 0 {
        unit_model.set_heap(heap);
    } else {
        // observed: the call site passes a second word, 3.
        platform::call2(HEAP_DESTROY, unit_model.heap(), 3);
    }
    platform::call0(HEAP_SAVE_ROOT);
    platform::call1(HEAP_SWAP_ROOT, unit_model.heap());
}

// ---------------------------------------------------------------------------
// 0x80083B30
// ---------------------------------------------------------------------------

/// Tail-branch thunk for the saved-root-heap restore at `0x8016E980`.
///
/// The four-byte body is a single unconditional branch to
/// [`crate::resource::registry::m_heap_restore_current_heap`]; expressing it as a call to that
/// translated function keeps the same observable behaviour because the target
/// returns straight to this thunk's caller and the thunk has no stack frame of
/// its own.
///
/// # Original
/// - Ghidra: `thunk_FUN_8016e980` at `0x80083B30` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083b30_thunk_FUN_8016e980.c`
/// - observed: `functions.tsv` gives 4 bytes, and the word at `0x80083B30` in
///   `work/dol/main.elf` is `0x480EAE50`, i.e. `b 0x8016E980` (opcode 18,
///   `LI = 0xEAE50`). The export prints the target body, which restores the
///   saved root heap and clears the save slot.
///
/// # Arguments
/// None. The thunk forwards the caller's registers unchanged, and the target
/// reads only the `r13`-relative heap save slot.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None of its own; the target swaps the root heap and clears the save slot.
///
/// # Safety
/// Must run on the original `r13` small-data base, as
/// [`crate::resource::registry::m_heap_restore_current_heap`] requires.
///
/// # Confidence
/// high - the 4-byte `b 0x8016E980` is verified in the ELF and the export is
/// the target body verbatim.
pub unsafe fn d_bg_unit_restore_current_heap() {
    crate::resource::registry::m_heap_restore_current_heap();
}

// ---------------------------------------------------------------------------
// 0x80083F90 / 0x80083B40
// ---------------------------------------------------------------------------

/// Maps a world tile coordinate to an index in the model's `+0x408` table.
///
/// The index is `((x >> 8) & 0xFF) + ((y >> 2) & 0x3FC0)`; values above
/// `0x7FF` are clamped to `0`. The function returns the byte stored at that
/// index, which is the tile's palette-block number.
///
/// # Original
/// - Ghidra: `FUN_80083f90` at `0x80083F90` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083f90_FUN_80083f90.c`
/// - observed: `uVar1 = (param_2 >> 8 & 0xff) + (param_3 >> 2 & 0x3fc0);`
///   `if (0x7ff < uVar1) uVar1 = 0; return *(byte*)(param_1 + uVar1 + 0x408);`
///
/// # Arguments
/// - `model`: BG-unit model.
/// - `x`, `y`: tile coordinates.
///
/// # Returns
/// The byte at `model + index + 0x408`.
///
/// # Safety
/// `model` must be a readable model; `index` is clamped to `0x7FF`, so the
/// read stays inside the 0x800-byte table when the table is zero-filled as in
/// [`bg_unit_model_clear`].
///
/// # Confidence
/// high - single expression plus the clamp, all observed. The call from
/// `0x80083B40` is printed without arguments by Ghidra; `r3`/`r4`/`r5` are
/// already `model`/`x`/`y` at that call site.
pub unsafe fn bg_unit_model_tile_index(model: usize, x: u32, y: u32) -> u8 {
    let mut index = ((x >> 8) & 0xff) + ((y >> 2) & 0x3fc0);
    if index > 0x7ff {
        index = 0;
    }
    crate::game::layouts::RecBgUnitModelTileIndexModel::at(model as usize).block_table(index as usize)
}

/// Locates one 2-byte tile cell inside a BG-unit model.
///
/// Reads the palette-block number through [`bg_unit_model_tile_index`], then
/// indexes the block-pointer array at `+4`. Each block is 0x200 bytes; the
/// in-block offset is `((x >> 3) & 0x1E) + (y & 0xF0) * 2`. When `out_index`
/// is non-null the 16-bit block index is written through it. A null block
/// pointer yields `0`.
///
/// # Original
/// - Ghidra: `FUN_80083b40` at `0x80083B40` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083b40_FUN_80083b40.c`
/// - observed: `uVar1 = FUN_80083f90();` (arguments elided by Ghidra; r3/r4/r5
///   still hold `model`/`x`/`y`); `*param_4 = uVar1 & 0xffff`;
///   `iVar2 = *(int*)(model + (uVar1 & 0xffff)*4 + 4);` then
///   `iVar2 + (x >> 3 & 0x1e) + (y & 0xf0)*2`.
///
/// # Arguments
/// - `model`: BG-unit model.
/// - `x`, `y`: tile coordinates.
/// - `out_index`: optional address of a `u32` receiving the block index, or 0.
///
/// # Returns
/// The byte address of the tile's 2-byte cell, or `0` when the block is absent.
///
/// # Side effects
/// Writes four bytes through `out_index` when it is non-null.
///
/// # Safety
/// `model` must be readable; `out_index` must be null or writable.
///
/// # Confidence
/// high - the index arithmetic and both branches are observed; only the
/// elided call arguments are supplied from the register convention.
pub unsafe fn bg_unit_model_tile_at(
    model: usize,
    x: u32,
    y: u32,
    out_index: usize,) -> usize {
    let index = bg_unit_model_tile_index(model, x, y) as u32;
    if out_index != 0 {
        write_u32(out_index, index & 0xffff);
    }
    let block = crate::game::layouts::RecBgUnitModelTileAtModel::at(model as usize).buffers((index & 0xffff) as usize) as usize;
    if block == 0 {
        0
    } else {
        block + ((x >> 3) & 0x1e) as usize + ((y & 0xf0) * 2) as usize
    }
}

// ---------------------------------------------------------------------------
// 0x80083BD0
// ---------------------------------------------------------------------------

/// Resolves the model's three unit-name strings to table indices.
///
/// The model's stage slot `+0xC20` selects a row of the BG-manager name block.
/// Units 1, 2 and 3 are compared against three static string-pointer tables;
/// on a match the table index is stored at `+0xC10`, `+0xC14` and `+0xC18`
/// respectively. All three slots (and the unrelated `+0xC0C`) start as
/// `0xFFFFFFFF` and stay at that value when no entry matches.
///
/// # Original
/// - Ghidra: `FUN_80083bd0` at `0x80083BD0` (296 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083bd0_FUN_80083bd0.c`
/// - observed: the entry calls `FUN_802dcd70` (`__savegprlr_26`, which
///   preserves `r3`), so `iVar1` is the model argument; stores `-1` at
///   `+0xC0C..+0xC18`; `FUN_800813f0(manager,[model+0xC20],unit)` and a
///   `FUN_802e1ab4` scan of `0x28`, `0x10` and `6` table entries.
///
/// # Arguments
/// - `model`: BG-unit model whose name slots are filled.
///
/// # Side effects
/// Writes four dwords at `+0xC0C..+0xC18`; reads the BG manager through
/// [`G_BG_MANAGER`] and the stage slot at `+0xC20`.
///
/// # Safety
/// The manager must hold a populated name block for the model's stage, and the
/// three static tables must be readable.
///
/// # Confidence
/// medium - the loops and stores are observed; the table counts are direct
/// constants, but the meaning of the three name families is inferred from the
/// Ghidra string labels.
pub unsafe fn bg_unit_model_resolve_names(model: usize) {
    let manager = read_u32(G_BG_MANAGER) as usize;
    let unit_model = DBgUnit::at(model);
    let stage = unit_model.area();
    unit_model.set_tileset_index_0(0xffff_ffff);
    unit_model.set_tileset_index_1(0xffff_ffff);
    unit_model.set_tileset_index_2(0xffff_ffff);
    unit_model.set_tileset_index_3(0xffff_ffff);
    let mut unit = 1u32;
    for table in [
        (UNIT_NAMES_1, UNIT_NAMES_1_COUNT, DBgUnit::OFFSET_TILESET_INDEX_1),
        (UNIT_NAMES_2, UNIT_NAMES_2_COUNT, DBgUnit::OFFSET_TILESET_INDEX_2),
        (UNIT_NAMES_3, UNIT_NAMES_3_COUNT, DBgUnit::OFFSET_TILESET_INDEX_3),
    ] {
        let name = unit_name(manager, stage, unit);
        let mut entry = 0u32;
        while entry < table.1 {
            if platform::call2(STRCMP, name as u32, crate::game::layouts::RecBgUnitModelResolveNamesTable::at(table.0 as usize).unk_0(entry as usize)) == 0 {
                write_u32(model + table.2, entry);
                break;
            }
            entry += 1;
        }
        unit += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80083D00
// ---------------------------------------------------------------------------

/// Uploads one bgdat layer into a BG-unit model.
///
/// The layer is a `u16` command stream terminated by `0xFFFF`. Five words are
/// read per command; a command whose first word is `0xFFFF` only terminates
/// the walk, and `0x7FFF` is a no-op command. For every other command the high
/// nibble selects the unit and the low 12 bits select a two-byte texel pair.
/// The texel pair is resolved through [`bg_unit_u16`], the mesh base through
/// [`bg_unit_mesh_offset`], and the run is handed to either
/// [`bg_tile_run_fill`] or [`bg_tile_run_fill_wide`] depending on bit `0x80`
/// of the first mesh byte.
///
/// # Original
/// - Ghidra: `FUN_80083d00` at `0x80083D00` (284 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083d00_FUN_80083d00.c`
/// - observed: `iVar4` is `r3` (model) and `iVar6` is `r4` (layer); the stage
///   comes from `model+0xC20`; the descriptor passed to the run builders is
///   the caller's stack frame, with `+0xC00` = mesh pointer, `+0xC16..+0xC1C`
///   = the last four command words.
///
/// # Arguments
/// - `model`: BG-unit model whose stage is read at `+0xC20`.
/// - `layer`: address of the `u16` command stream.
///
/// # Side effects
/// Calls the BG-manager accessors and one of the two run builders per command.
/// The temporary descriptor is local to this function.
///
/// # Safety
/// `model` must be a live BG-unit model and `layer` a command stream that ends
/// in `0xFFFF`; the BG manager and stage object must be populated.
///
/// # Confidence
/// high - the command layout, the two descriptor branches and the five-word
/// stride are explicit. The descriptor field names are inferred from the two
/// callees.
pub unsafe fn bg_unit_tile_layer_upload(model: usize, layer: usize) {
    // observed: the stack frame is 0xC50 bytes; the run builders read a
    // 0xC20-byte prefix of it, so a local buffer preserves every read.
    let mut desc = crate::platform::GuestLocal::at_frame_unwritten(0x8, [0u8; 0xc20]);
    let desc_ptr = desc.as_mut_ptr() as usize;
    let mut index = 0u32;
    while crate::game::layouts::RecBgUnitTileLayerUploadLayer::at(layer as usize)
        .unk_0((index & 0xffff) as usize)
        != 0xffff
    {
        let command = crate::game::layouts::RecBgUnitTileLayerUploadLayer::at(layer as usize)
            .unk_0((index & 0xffff) as usize);
        let field_1 = crate::game::layouts::RecBgUnitTileLayerUploadLayer::at(layer as usize)
            .unk_2((index & 0xffff) as usize);
        let field_2 = crate::game::layouts::RecBgUnitTileLayerUploadLayer::at(layer as usize)
            .unk_4((index & 0xffff) as usize);
        let field_3 = crate::game::layouts::RecBgUnitTileLayerUploadLayer::at(layer as usize)
            .unk_6((index & 0xffff) as usize);
        let field_4 = crate::game::layouts::RecBgUnitTileLayerUploadLayer::at(layer as usize)
            .unk_8((index & 0xffff) as usize);
        crate::platform::write_u16(desc_ptr + 0xc14, command);
        SBgPseudoModelDescS::at(desc_ptr).set_start_x(field_1);
        SBgPseudoModelDescS::at(desc_ptr).set_start_y(field_2);
        SBgPseudoModelDescS::at(desc_ptr).set_width(field_3);
        SBgPseudoModelDescS::at(desc_ptr).set_height(field_4);
        if command != 0x7fff {
            let unit = (command >> 0xc) as u32;
            let texel = ((command & 0xfff) as i32) * 2;
            let lookup = |addr: usize, index: u32| {
                crate::platform::call4(
                    addr,
                    read_u32(G_BG_MANAGER),
                    DBgUnit::at(model).area() as u32,
                    unit,
                    index,
                )
            };
            let texel_lo = lookup(0x8008_1870, texel as u32) & 0xffff;
            crate::platform::write_u16(desc_ptr + 0xc12, texel_lo as u16);
            let texel_hi = lookup(0x8008_1870, (texel + 1) as u32);
            let mesh = lookup(0x8008_1890, read_u16(desc_ptr + 0xc12) as u32) as usize;
            SBgPseudoModelDescS::at(desc_ptr).set_tile_data(mesh as u32);

            // observed: the low byte of the texel pair is not consumed by the
            // two run builders; the original also stores it into the frame.
            crate::platform::write_u8(desc_ptr + 0xc04, texel_hi as u8);
            crate::platform::write_u8(desc_ptr + 0xc05, (texel_hi >> 8) as u8);
            if (read_u8(mesh) & 0x80) == 0 {
                crate::platform::call2(0x8008_5780, model as u32, desc_ptr as u32);
            } else {
                crate::platform::call2(0x8008_59F0, model as u32, desc_ptr as u32);
            }
        }
        index = index.wrapping_add(5);
    }
}

// ---------------------------------------------------------------------------
// 0x80083870
// ---------------------------------------------------------------------------

/// Finds the first BG-unit tile cell that overlaps a collision rectangle and
/// allocates its palette slot.
///
/// The model is cleared first, then a 64 × 32 grid of 16-unit cells is walked.
/// Each cell is tested against every rectangle in stage-section 5 (12 `u16`
/// values per entry, `0x18` bytes); a hit allocates the cell's palette and
/// stops the scan. After the scan the model's `+0xC28` byte records whether the current
/// stage is *not* world 2 / stage 0x18 / area 1.
///
/// # Original
/// - Ghidra: `FUN_80083870` at `0x80083870` (608 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80083870_FUN_80083870.c`
/// - observed: cell index `0..0x7FF`; cell x = `(i & 0x3F) * 16`, cell y =
///   `(i >> 6) * 16`; the rectangle high corner adds 1.0 for a set low nibble;
///   the rectangle test is `0x800B3100`; `0x80081BE0(2,0x18,1)` sets `+0xC28`.
///
/// # Arguments
/// - `model`: BG-unit model (its `+0xC20` is the stage slot).
///
/// # Side effects
/// Clears the model tables, may write palette bytes, and always writes
/// `model+0xC28`.
///
/// # Safety
/// `model` and the stage object behind `r13-0x57E8` must be readable; the
/// section-5 pointer must address `count*0xC` readable bytes.
///
/// # Confidence
/// medium - the grid arithmetic and both rectangle tests are literal; the
/// `0x800B3100` `f1` argument is ignored by that helper, so it is omitted.
pub unsafe fn bg_unit_collision_scan(model: usize) {
    bg_unit_model_resolve_names(model);
    bg_unit_model_clear(model);
    bg_unit_model_alloc_palette(model, 0);
    let stage_index = DBgUnit::at(model).area() as usize;
    let mut stage = read_u32(G_STAGE_OBJECTS) as usize + stage_index * 0x3B0;
    if SStageObjectS::at(stage as usize).valid() == 0 {
        stage = 0;
    }
    let cell_size = read_f32(W31_F_CELL);
    let one = read_f32(W31_F_ONE_B);
    let mut cell = 0u32;
    loop {
        let cell_x = (cell & 0x3F) as f32 * 16.0;
        let cell_y = (cell >> 6) as f32 * 16.0;
        let low = crate::platform::GuestLocal::new( [cell_x, cell_y]);
        let high = crate::platform::GuestLocal::new( [cell_size + cell_x, cell_size + cell_y]);
        let entries = SStageObjectS::at(stage as usize).valid() as usize;
        let count = SStageObjectS::at(stage as usize).unk_9c() as usize;
        let mut entry = 0usize;
        let mut cursor = entries;
        while entry < count {
            let x0 = (crate::game::layouts::RecBgUnitCollisionScanCursor::at(cursor as usize).unk_0() >> 4) as f32;
            let y0 = (SBgCheckCellS::at(cursor as usize).unk_2() >> 4) as f32;
            let mut x1 = x0 + (crate::game::layouts::RecBgUnitCollisionScanCursor::at(cursor as usize).word_b() >> 4) as f32;
            let mut y1 = y0 + (SBgCheckCellS::at(cursor as usize).unk_6() >> 4) as f32;
            if crate::game::layouts::RecBgUnitCollisionScanCursor::at(cursor as usize).word_b() & 0xF != 0 {
                x1 += one;
            }
            if SBgCheckCellS::at(cursor as usize).unk_6() & 0xF != 0 {
                y1 += one;
            }
            let rect_low = crate::platform::GuestLocal::new( [x0, y0]);
            let rect_high = crate::platform::GuestLocal::new( [x1, y1]);
            let hit = platform::call4(
                0x800B_3100,
                low.as_ptr() as u32,
                high.as_ptr() as u32,
                rect_low.as_ptr() as u32,
                rect_high.as_ptr() as u32,
            );
            if hit != 0 {
                bg_unit_model_alloc_palette(model, cell as i32);
                break;
            }
            // observed: `puVar8 + 0xc` on a `u16 *` advances 0x18 bytes.
            cursor += 0x18;
            entry += 1;
        }
        cell += 1;
        if 0x7FF < cell as i32 {
            let current =
                is_current_stage_unit(2, 0x18, 1);
            DBgUnit::at(model).set_unk_c28((current == 0) as u8);
            return;
        }
    }
}

/// Fills one axis-aligned rectangle of a bgdat layer with tile runs.
///
/// The layer stream at `desc+0xC00` opens with a direction byte (`0x80..0x83`
/// or `0x90..0x93`) that `0x800859F0` already classified. The nine-word
/// descriptor `layer` holds three sections, each as `(row table, width,
/// height)`: section 0 at words `0..2`, section 1 at `3..5` and section 2 at
/// `6..8`. A section's row table stores the byte offset of one row of the layer
/// stream, and its height is the ring size the run builder cycles through.
///
/// * `0x80` walks rows downward and columns rightward, filling the row from
///   `x` with section 0, then the cells right of the body from section 2 and
///   the cells left of `x` from section 1 at column 0.
/// * `0x81` is the mirrored case: columns walk leftward from `x + width - 1`,
///   section 2 fills the cells left of `x` with a negative run and section 1
///   the cells right of the body.
/// * `0x82`/`0x83` walk rows upward (and clamp against the `+0xC1C` height).
///   `0x82` walks columns rightward, `0x83` leftward.
/// * `0x90..0x93` repeat those four walks with the extra seam blocks: they
///   shift rows by the section heights (words 2 and 5) and bound the leading
///   block by word 4 instead of reusing the body width.
///
/// # Original
/// - Ghidra: `FUN_80084690` at `0x80084690` (4328 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80084690_FUN_80084690.c`
/// - observed: `FUN_802dcd68`/`FUN_802dcdb4` are `__savegprlr_24`/
///   `__restgprlr_24`; the export's `iVar4`/`uVar2` are the saved `r4`/`r3`, so
///   the real arguments are `r3` owner, `r4` desc, `r5` x, `r6` y, `r7` layer
///   (restored at `0x800846a8..0x800846bc` before the switch).
/// - observed: the dispatch `lbz r3,0(r8)` / `addi r0,r3,-0x80` /
///   `cmpli r0,0x13` at `0x800846b4..0x800846c8` indexes the jump table at
///   `0x80310348`; only the eight cases below are implemented.
/// - observed: two call sites print without the fourth argument
///   (`0x800848bc`, `0x80084b0c`); `r6` still holds `lhz r6,0xC1A(r28)` from
///   `0x800848a4`/`0x80084b04` there, so both pass the `+0xC1A` width, i.e.
///   `min(x, width)` clipped at the width.
/// - observed: the section heights at words `2`, `5` and `8` are both the row
///   loop bound and the ring size (`if (iVar3 == param_5[N]) iVar3 = 0;`), and
///   `0x800859F0` writes those words from its run counts.
/// - inferred: word 4 is a run width for sections 1 and 2 because it is passed
///   straight to `0x80083FC0` as a cell count and bounds `x + w4 <= 0xC1A`.
/// - observed: `sVar1` is `(short)x`, so every cursor store is a 16-bit add.
///
/// # Arguments
/// - `owner`: BG-unit owner forwarded to `0x80083EC0`, `0x80083E20` and
///   `0x80086B20`; also the `r3` half of every `0x80083FC0` call.
/// - `desc`: the pseudo-model descriptor with `+0xC00` stream pointer, the
///   `+0xC0C`/`+0xC0E` cursors, the `+0xC16`/`+0xC18` origins and the
///   `+0xC1A`/`+0xC1C` width/height limits.
/// - `x`, `y`: destination cell of the block origin.
/// - `layer`: nine-word blit descriptor built by `0x800859F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two cursors and emits one cell per source offset through
/// `w108_tile_emit`; `0x80083FC0` additionally advances the cursor and stores
/// the run terminator into the private stack word.
///
/// # Safety
/// `desc` must be the live `0xC20`-byte frame with a readable `+0xC00` pointer,
/// every non-null section table must point at `height` readable row words, and
/// those words must index a `0xFE`-terminated run of the layer stream.
///
/// # Confidence
/// medium - the direction byte, all eight arms, every loop bound, ring size and
/// field offset are literal in the export and the code bytes; the section roles
/// and word 4 come from how `0x800859F0` fills the table and how the arms use
/// it, not from a symbol table.
pub unsafe fn d_bg_unit_c_expand_directional_object_section(owner: u32, desc: usize, x: i32, y: i32, layer: usize) {
    let mode = read_u8(SBgPseudoModelDescS::at(desc).tile_data() as usize);
    let width = SBgPseudoModelDescS::at(desc).width() as i32;
    let height = SBgPseudoModelDescS::at(desc).height() as i32;
    let sx = x as i16;
    let cols = w117_layer_word(layer, 1);
    let rows = w117_layer_word(layer, 2);

    match mode {
        0x80 => {
            // observed: rows come from section 0 bottom-up, columns run right.
            let mut row = 0i32;
            while row < rows && y - row > -1 {
                w117_cursor_y(desc, y - row);
                let mut cell = w117_section_cell(layer, 0, (rows - row - 1) * 4);
                let mut col = 0i32;
                while col < cols && x + col < width {
                    w117_cursor_x(desc, x + col);
                    w108_tile_emit(owner, desc, cell);
                    cell = cell.wrapping_add(3);
                    col += 1;
                }
                row += 1;
            }
            // observed: the remainder of each row continues from section 2.
            if x + cols < width && w117_layer_word(layer, 6) != 0 {
                let mut index = w117_layer_word(layer, 8);
                let mut row = 0i32;
                loop {
                    index -= 1;
                    if !(row < rows && y - row > -1) {
                        break;
                    }
                    w117_cursor_y(desc, y - row);
                    w117_cursor_x(desc, x + cols);
                    let cell = w117_section_cell(layer, 6, index * 4);
                    w117_run(owner, desc, cell, (width - x) - cols);
                    if index == 0 {
                        index = w117_layer_word(layer, 8);
                    }
                    row += 1;
                }
            }
            // observed: the cells left of `x` are section 1 at column 0.
            if x > 0 && w117_layer_word(layer, 3) != 0 {
                let mut index = w117_layer_word(layer, 5);
                let mut row = 0i32;
                loop {
                    index -= 1;
                    if !(row < rows && y - row > -1) {
                        break;
                    }
                    w117_cursor_x(desc, 0);
                    w117_cursor_y(desc, y - row);
                    let cell = w117_section_cell(layer, 3, index * 4);
                    let count = if width < x { width } else { x };
                    w117_run(owner, desc, cell, count);
                    if index == 0 {
                        index = w117_layer_word(layer, 5);
                    }
                    row += 1;
                }
            }
        }
        0x81 => {
            // observed: columns walk leftward from the last body column.
            let mut row = 0i32;
            while row < rows && y - row > -1 {
                w117_cursor_x(desc, cols.wrapping_add(sx as i32).wrapping_sub(1));
                w117_cursor_y(desc, y - row);
                let mut col = cols;
                // observed: the export's `(1 - cols) * -3` is `(cols - 1) * 3`.
                let mut cell = (cols - 1) * 3 + w117_section_cell(layer, 0, (rows - row - 1) * 4);
                loop {
                    col -= 1;
                    if !(col > -1 && x + col > -1) {
                        break;
                    }
                    w108_tile_emit(owner, desc, cell);
                    SBgPseudoModelDescS::at(desc).set_cursor_x(SBgPseudoModelDescS::at(desc).cursor_x().wrapping_sub(1));
                    cell = cell.wrapping_sub(3);
                }
                row += 1;
            }
            // observed: section 2 covers the cells left of `x` with a negative run.
            if x > 0 && w117_layer_word(layer, 6) != 0 {
                let mut index = w117_layer_word(layer, 8);
                let mut row = 0i32;
                loop {
                    index -= 1;
                    if !(row < rows && y - row > -1) {
                        break;
                    }
                    w117_cursor_x(desc, 0);
                    w117_cursor_y(desc, y - row);
                    let cell = w117_section_cell(layer, 6, index * 4);
                    let count = if width < x { width } else { x };
                    w117_run(owner, desc, cell, -count);
                    if index == 0 {
                        index = w117_layer_word(layer, 8);
                    }
                    row += 1;
                }
            }
            // observed: section 1 continues right of the body, clipped at column 0.
            if x + cols < width && w117_layer_word(layer, 3) != 0 {
                let mut index = w117_layer_word(layer, 5);
                let mut row = 0i32;
                loop {
                    index -= 1;
                    if !(row < rows && y - row > -1) {
                        break;
                    }
                    let cell = w117_section_cell(layer, 3, index * 4);
                    w117_cursor_y(desc, y - row);
                    if x + cols < 0 {
                        w117_cursor_x(desc, 0);
                        w117_run(owner, desc, cell, width);
                    } else {
                        w117_cursor_x(desc, x + cols);
                        w117_run(owner, desc, cell, (width - x) - cols);
                    }
                    if index == 0 {
                        index = w117_layer_word(layer, 5);
                    }
                    row += 1;
                }
            }
        }
        0x82 => {
            // observed: rows run upward, columns rightward, bounded by +0xC1C.
            let mut row_offset = 0i32;
            let mut row = 0i32;
            while row < rows && y + row < height {
                w117_cursor_x(desc, sx as i32);
                w117_cursor_y(desc, y + row);
                let mut cell = w117_section_cell(layer, 0, row_offset);
                let mut col = 0i32;
                while col < cols && x + col < width {
                    w108_tile_emit(owner, desc, cell);
                    SBgPseudoModelDescS::at(desc).set_cursor_x(SBgPseudoModelDescS::at(desc).cursor_x().wrapping_add(1));
                    cell = cell.wrapping_add(3);
                    col += 1;
                }
                row_offset += 4;
                row += 1;
            }
            if x + cols < width && w117_layer_word(layer, 6) != 0 {
                let mut index = 0i32;
                let mut row = 0i32;
                while row < rows && y + row < height {
                    let column = w117_layer_word(layer, 1);
                    w117_cursor_y(desc, y + row);
                    w117_cursor_x(desc, column.wrapping_add(x));
                    let cell = w117_section_cell(layer, 6, index * 4);
                    w117_run(owner, desc, cell, (width - x) - cols);
                    index += 1;
                    if index == w117_layer_word(layer, 8) {
                        index = 0;
                    }
                    row += 1;
                }
            }
            if x > 0 && w117_layer_word(layer, 3) != 0 {
                let mut index = 0i32;
                let mut row = 0i32;
                while row < rows && y + row < height {
                    w117_cursor_x(desc, 0);
                    w117_cursor_y(desc, y + row);
                    let cell = w117_section_cell(layer, 3, index * 4);
                    let count = if width < x { width } else { x };
                    w117_run(owner, desc, cell, count);
                    index += 1;
                    if index == w117_layer_word(layer, 5) {
                        index = 0;
                    }
                    row += 1;
                }
            }
        }
        0x83 => {
            // observed: rows run upward, columns leftward.
            let mut row_offset = 0i32;
            let mut row = 0i32;
            while row < rows && y + row < height {
                w117_cursor_x(desc, cols.wrapping_add(sx as i32).wrapping_sub(1));
                w117_cursor_y(desc, y + row);
                let mut col = cols;
                let mut cell = (cols - 1) * 3 + w117_section_cell(layer, 0, row_offset);
                loop {
                    col -= 1;
                    if !(col > -1 && x + col > -1) {
                        break;
                    }
                    w108_tile_emit(owner, desc, cell);
                    SBgPseudoModelDescS::at(desc).set_cursor_x(SBgPseudoModelDescS::at(desc).cursor_x().wrapping_sub(1));
                    cell = cell.wrapping_sub(3);
                }
                row_offset += 4;
                row += 1;
            }
            if x > 0 && w117_layer_word(layer, 6) != 0 {
                let mut index = 0i32;
                let mut row = 0i32;
                while row < rows && y + row < height {
                    w117_cursor_x(desc, 0);
                    w117_cursor_y(desc, y + row);
                    let cell = w117_section_cell(layer, 6, index * 4);
                    let count = if width < x { width } else { x };
                    w117_run(owner, desc, cell, -count);
                    index += 1;
                    if index == w117_layer_word(layer, 8) {
                        index = 0;
                    }
                    row += 1;
                }
            }
            if x + cols < width && w117_layer_word(layer, 3) != 0 {
                let mut index = 0i32;
                let mut row = 0i32;
                while row < rows && y + row < height {
                    let cell = w117_section_cell(layer, 3, index * 4);
                    w117_cursor_y(desc, y + row);
                    if x + cols < 0 {
                        w117_cursor_x(desc, 0);
                        w117_run(owner, desc, cell, width);
                    } else {
                        w117_cursor_x(desc, x + cols);
                        w117_run(owner, desc, cell, (width - x) - cols);
                    }
                    index += 1;
                    if index == w117_layer_word(layer, 5) {
                        index = 0;
                    }
                    row += 1;
                }
            }
        }
        0x90 => {
            let edge = w117_layer_word(layer, 4);
            // observed: section 1 fills a column of `edge`-wide runs at `x`.
            if x + edge <= width && w117_layer_word(layer, 3) != 0 {
                let mut index = w117_layer_word(layer, 5);
                let mut slot = 0i32;
                loop {
                    index -= 1;
                    if !(index > -1 && y - index > -1) {
                        break;
                    }
                    w117_cursor_x(desc, sx as i32);
                    w117_cursor_y(desc, y - index);
                    let cell = w117_section_cell(layer, 3, slot * 4);
                    w117_run(owner, desc, cell, edge);
                    slot += 1;
                    if slot == w117_layer_word(layer, 5) {
                        slot = 0;
                    }
                }
            }
            let body_cols = w117_layer_word(layer, 1);
            // observed: the body rows start `+5` rows below `y`.
            if x + body_cols <= width {
                let offset = w117_layer_word(layer, 5);
                let mut row = 0i32;
                loop {
                    let delta = (y - offset) - row;
                    if !(row < rows && delta > -1) {
                        break;
                    }
                    w117_cursor_y(desc, delta);
                    let mut cell = w117_section_cell(layer, 0, (rows - row - 1) * 4);
                    let mut col = 0i32;
                    while col < body_cols && x + col < width {
                        w117_cursor_x(desc, x + col);
                        w108_tile_emit(owner, desc, cell);
                        cell = cell.wrapping_add(3);
                        col += 1;
                    }
                    row += 1;
                }
            }
            if x + body_cols <= width && w117_layer_word(layer, 6) != 0 {
                w117_cursor_x(desc, x + body_cols);
                let mut index = w117_layer_word(layer, 8);
                let offset = w117_layer_word(layer, 5);
                let mut row = 0i32;
                loop {
                    index -= 1;
                    let delta = (y - offset) - row;
                    if !(row < rows && delta > -1) {
                        break;
                    }
                    w117_cursor_y(desc, delta);
                    let cell = w117_section_cell(layer, 6, index * 4);
                    w117_run(owner, desc, cell, body_cols);
                    if index == 0 {
                        index = w117_layer_word(layer, 8);
                    }
                    row += 1;
                }
            }
        }
        0x91 => {
            if x + cols <= width {
                let mut row_offset = 0i32;
                let mut row = 0i32;
                while row < rows && y + row < height {
                    w117_cursor_x(desc, cols.wrapping_add(sx as i32).wrapping_sub(1));
                    w117_cursor_y(desc, y + row);
                    let mut col = cols;
                    let mut cell =
                        (cols - 1) * 3 + w117_section_cell(layer, 0, row_offset);
                    loop {
                        col -= 1;
                        if !(col > -1 && x + col > -1) {
                            break;
                        }
                        w108_tile_emit(owner, desc, cell);
                        SBgPseudoModelDescS::at(desc).set_cursor_x(SBgPseudoModelDescS::at(desc).cursor_x().wrapping_sub(1));
                        cell = cell.wrapping_sub(3);
                    }
                    row_offset += 4;
                    row += 1;
                }
            }
            let edge = w117_layer_word(layer, 4);
            // observed: this arm iterates the section-1 height, not the body
            // height, and shifts every row by the section-0 height.
            if x + edge <= width && w117_layer_word(layer, 3) != 0 {
                let mut index = 0i32;
                let mut row = 0i32;
                let shift = w117_layer_word(layer, 2);
                while row < w117_layer_word(layer, 5)
                    && shift + y + row < height
                {
                    w117_cursor_x(desc, sx as i32);
                    w117_cursor_y(desc, shift + y + row);
                    let cell = w117_section_cell(layer, 3, index * 4);
                    w117_run(owner, desc, cell, edge);
                    index += 1;
                    if index == w117_layer_word(layer, 5) {
                        index = 0;
                    }
                    row += 1;
                }
            }
        }
        0x92 => {
            if x + cols <= width {
                let mut row_offset = 0i32;
                let mut row = 0i32;
                let shift = w117_layer_word(layer, 5);
                while row < rows && shift + y + row < height {
                    w117_cursor_x(desc, cols.wrapping_add(sx as i32).wrapping_sub(1));
                    w117_cursor_y(desc, shift + y + row);
                    let mut col = cols;
                    let mut cell =
                        (cols - 1) * 3 + w117_section_cell(layer, 0, row_offset);
                    loop {
                        col -= 1;
                        if !(col > -1 && x + col > -1) {
                            break;
                        }
                        w108_tile_emit(owner, desc, cell);
                        SBgPseudoModelDescS::at(desc).set_cursor_x(SBgPseudoModelDescS::at(desc).cursor_x().wrapping_sub(1));
                        cell = cell.wrapping_sub(3);
                    }
                    row_offset += 4;
                    row += 1;
                }
            }
            let edge = w117_layer_word(layer, 4);
            if x + cols <= width && w117_layer_word(layer, 3) != 0 {
                let mut index = 0i32;
                let mut row = 0i32;
                while row < w117_layer_word(layer, 5) && y + row < height {
                    w117_cursor_x(desc, sx as i32);
                    w117_cursor_y(desc, y + row);
                    let cell = w117_section_cell(layer, 3, index * 4);
                    w117_run(owner, desc, cell, edge);
                    index += 1;
                    if index == w117_layer_word(layer, 5) {
                        index = 0;
                    }
                    row += 1;
                }
            }
            if x + cols <= width && w117_layer_word(layer, 6) != 0 {
                let mut index = 0i32;
                let mut row = 0i32;
                while row < rows && y + row < height {
                    w117_cursor_y(desc, y + row);
                    w117_cursor_x(desc, cols.wrapping_add(x));
                    let cell = w117_section_cell(layer, 6, index * 4);
                    w117_run(owner, desc, cell, edge);
                    index += 1;
                    if index == w117_layer_word(layer, 8) {
                        index = 0;
                    }
                    row += 1;
                }
            }
        }
        0x93 => {
            let edge = w117_layer_word(layer, 4);
            // observed: section 1 is shifted up by the body height here.
            if x + edge <= width && w117_layer_word(layer, 3) != 0 {
                let mut index = w117_layer_word(layer, 5);
                let mut slot = 0i32;
                let shift = w117_layer_word(layer, 2);
                loop {
                    index -= 1;
                    if !(index > -1 && (y - index) - shift > -1) {
                        break;
                    }
                    w117_cursor_x(desc, sx as i32);
                    w117_cursor_y(desc, (y - index) - shift);
                    let cell = w117_section_cell(layer, 3, slot * 4);
                    w117_run(owner, desc, cell, edge);
                    slot += 1;
                    if slot == w117_layer_word(layer, 5) {
                        slot = 0;
                    }
                }
            }
            // observed: the body loop has no `+0xC1A` clipping.
            if x + cols <= width {
                let mut row = 0i32;
                while row < rows && y - row > -1 {
                    w117_cursor_y(desc, y - row);
                    let mut cell = w117_section_cell(layer, 0, (rows - row - 1) * 4);
                    let mut col = 0i32;
                    while col < cols {
                        w117_cursor_x(desc, col + x);
                        w108_tile_emit(owner, desc, cell);
                        cell = cell.wrapping_add(3);
                        col += 1;
                    }
                    row += 1;
                }
            }
        }
        _ => {}
    }
}
