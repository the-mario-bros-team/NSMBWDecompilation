//! `dSelectCursor_c`: 7 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;
use crate::game::layouts::{DSelectCursor};
use crate::game::layouts::{LytPane};
use crate::game::layouts::{SelectCursorRow};
use crate::game::layouts::{SelectCursorQuad};
use crate::game::layouts::{UirSelectCursorSource};
use crate::game::layouts::{UirSelectCursorChild};
use crate::game::layouts::{UirSelectCursorFirstChild};
use crate::game::layouts::{SelectCursorRow4};

/// Closes one entry of the `0x264`-stride record array.
///
/// # Original
/// - Ghidra: `FUN_8010C780` at `0x8010C780` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c780_FUN_8010c780.c`
///
/// # Arguments
/// * `this` - controller object.
/// * `index` - record index; the record base is `this + index * 0x264`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// If the record's `+0x304` byte is set, clears it, calls
/// `0x802E1938(record + 0x305, r13 - 0x6460)` and clears bit 0 of the child
/// byte at `child + 0xBB`, where `child = record + 0x2DC`.
///
/// # Safety
/// `this + index * 0x264` must be a live record and `+0x2DC` a live child.
///
/// # Confidence
/// medium - the guard, call and bit clear are literal; the record/child roles
/// are inferred from the active-byte layout.
pub unsafe fn select_cursor_cancel(this: usize, index: u32) {
    // `mulli r31,r4,612`: the stride is 0x264.
    let record = this + index as usize * 0x264;
    let cursor_row = SelectCursorRow::at(record);
    if cursor_row.unk_304() != 0 {
        cursor_row.set_unk_304(0);
        platform::call2(
            W92_FUN_802E1938,
            (record + 0x305) as u32,
            W92_SDA_6460 as u32,
        );
        let child = cursor_row.unk_2dc() as usize;
        LytPane::at(child as usize).set_flags_bb(LytPane::at(child as usize).flags_bb() & 0xFE);
    }
}

/// Copies one byte into the four children of a `0x264`-stride record.
///
/// # Original
/// - Ghidra: `FUN_8010C9A0` at `0x8010C9A0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c9a0_FUN_8010c9a0.c`
///
/// # Arguments
/// * `this` - controller object.
/// * `source` - record whose `+0xB9` byte is read.
/// * `index` - record index; the record base is `this + index * 0x264`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `source + 0xB9` byte to `+0xB8` of the four children at
/// `record + 0x2E0`, `+0x2E4`, `+0x2E8` and `+0x2EC`.
///
/// # Safety
/// The four child words must point at live objects with a writable byte at
/// `+0xB8`.
///
/// # Confidence
/// high - the four stores and their order are literal.
pub unsafe fn select_cursor_set_alpha(this: usize, source: usize, index: u32) {
    let source_fields = UirSelectCursorSource::at(source);
    let value = source_fields.unk_b9();
    // `mulli r0,r5,612`: the stride is 0x264.
    let record = this + index as usize * 0x264;
    for offset in [0x2E0usize, 0x2E4, 0x2E8, 0x2EC] {
        let child = platform::read_u32(record + offset) as usize;
        let child_fields = UirSelectCursorChild::at(child);
        child_fields.set_unk_b8(value);
    }
}

/// Constructs the five-record `0x264`-stride layout controller.
///
/// Calls the base constructor, installs vtable `0x803227B0` at `+0x60`,
/// constructs the layout at `+0x70`, builds five `0x264`-byte records at
/// `+0x144` with [`layout_ct`]/[`layout_dt`] as constructor/destructor
/// pair, publishes the controller at `r13 - 0x53B8` and clears `+0xD38`.
///
/// # Original
/// - Ghidra: `FUN_8010C050` at `0x8010C050` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c050_FUN_8010c050.c`
///
/// # Arguments
/// * `this` - controller storage, at least `0x144 + 5 * 0x264` bytes.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Two constructions, one five-element array construction and one global
/// publish.
///
/// # Safety
/// `this` must be writable through `+0xD38`; the array constructor must accept
/// the two function pointers.
///
/// # Confidence
/// high - the vtable, element size, element count and the two callbacks are
/// literal.
pub unsafe fn select_cursor_ct(this: usize) -> usize {
    let select_cursor = DSelectCursor::at(this);
    platform::call1(FUN_8006C420, this as u32);
    platform::write_u32(this + crate::game::layouts::DSelectCursor::OFFSET_VPTR, W97_VTABLE_803227B0 as u32);
    platform::call1(W92_FUN_80006AA0, (this + 0x70) as u32);
    platform::call5(
        FUN_802DC9A0,
        (this + 0x144) as u32,
        W97_FUN_8010C0C0 as u32,
        W97_FUN_8010C110 as u32,
        0x264,
        5,
    );
    platform::write_u32(W97_SDA_53B8, this as u32);
    select_cursor.set_unk_d38(0);
    this
}

/// Constructs one `0x264`-byte record and clears its four depth words.
///
/// # Original
/// - Ghidra: `FUN_8010C0C0` at `0x8010C0C0` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c0c0_FUN_8010c0c0.c`
///
/// # Arguments
/// * `this` - the record being constructed.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One layout construction and four `0.0f` stores at `+0x228..+0x234`.
///
/// # Safety
/// `this` must be writable through `+0x234` and hold a live layout object.
///
/// # Confidence
/// high - the four stores and the `r2 - 0x5D78` constant are literal; the
/// export drops the constructor's receiver, but the paired destructor
/// `0x8010C110` passes the same record pointer to its `0x800C89A0`
/// counterpart, which fixes the receiver to `this`.
pub unsafe fn layout_ct(this: usize) -> usize {
    let select_cursor = DSelectCursor::at(this);
    platform::call1(W97_FUN_800C8950, this as u32);
    let zero = platform::read_f32(W97_R2_5D78_ZERO);
    select_cursor.set_unk_228(zero);
    select_cursor.set_unk_22c(zero);
    select_cursor.set_unk_230(zero);
    select_cursor.set_unk_234(zero);
    this
}

/// Destroys one `0x264`-byte record and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8010C110` at `0x8010C110` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c110_FUN_8010c110.c`
///
/// # Arguments
/// * `this` - record, possibly null.
/// * `free_base` - when positive, the record is released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// `0x800C89A0(this, -1)` and, when `free_base > 0`, `0x802B9280(this)`.
///
/// # Safety
/// A non-null `this` must be a constructed record.
///
/// # Confidence
/// high - the `-1` destructor argument and the conditional free are literal.
pub unsafe fn layout_dt(this: usize, free_base: i32) -> usize {
    if this != 0 {
        platform::call2(W97_FUN_800C89A0, this as u32, 0xFFFF_FFFF);
        if free_base > 0 {
            platform::call1(FUN_802B9280, this as u32);
        }
    }
    this
}

/// Lays out the five child quads of one `0x264`-byte record.
///
/// Clears bit 0 of the record's `+0x2DC` child byte and copy bits 1, then
/// computes the record's centre from the `+0x384`/`+0x388` bases plus the
/// `+0x390`/`+0x394` offsets, mirrored by the axis bytes `+0x39C`/`+0x39D`.
/// The centre goes into the `+0x2DC` child; the four children at
/// `+0x2F4..+0x300` receive the four corner offsets scaled by `0.5f` and the
/// `+0x374`/`+0x378` extents. Finally decrements the `+0x3A0` timer by `0x1A`
/// while `+0x3A4` is set and closes the record when it underflows.
///
/// # Original
/// - Ghidra: `FUN_8010C510` at `0x8010C510` (624 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c510_FUN_8010c510.c`
///
/// # Arguments
/// * `this` - layout controller built by [`select_cursor_ct`].
/// * `index` - record index; the record is `this + index * 0x264`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five child transforms, the record timer and one possible record close.
///
/// # Safety
/// The record and its five child pointers must be live.
///
/// # Confidence
/// medium - all offsets, the two axis branches and the `0.5f`/`0.0f`
/// constants (`r2 - 0x5D74`/`r2 - 0x5D78`, decoded from `work/dol/main.elf`)
/// are literal; the corner order is derived from the `uVar11` ladder, and
/// `0x8010C780` is called by raw address because the export drops its
/// receiver and record index.
pub unsafe fn select_cursor_pos_set(this: usize, index: usize) {
    let record = (this as u32).wrapping_add((index as u32).wrapping_mul(0x264)) as usize;
    let cursor_row = SelectCursorRow::at(record);
    let child = cursor_row.unk_2dc() as usize;
    LytPane::at(child as usize).set_flags_bb((LytPane::at(child as usize).flags_bb() & 0xFE) | 1);
    let half = platform::read_f32(W97_R2_5D74_HALF);
    let scaled_x = platform::fmuls(cursor_row.unk_36c() as f64, half as f64);
    let scaled_y = platform::fmuls(cursor_row.unk_370() as f64, half as f64);
    let span_x = cursor_row.unk_37c();
    let span_y = cursor_row.unk_380();
    let dx = platform::fmuls(scaled_x as f64, span_x as f64);
    let dy = platform::fmuls(scaled_y as f64, span_y as f64);
    let mut x = platform::fadds(cursor_row.unk_384() as f64, cursor_row.unk_390() as f64);
    match cursor_row.unk_39c() {
        0 => x = platform::fadds(x as f64, dx as f64),
        2 => x = platform::fsubs(x as f64, dx as f64),
        _ => {}
    }
    let mut y = platform::fadds(cursor_row.unk_388() as f64, cursor_row.unk_394() as f64);
    match cursor_row.unk_39d() {
        0 => y = platform::fsubs(y as f64, dy as f64),
        2 => y = platform::fadds(y as f64, dy as f64),
        _ => {}
    }
    let zero = platform::read_u32(W97_R2_5D78_ZERO);
    let child = cursor_row.unk_2dc() as usize;
    LytPane::at(child as usize).translate().set_x(x);
    LytPane::at(child as usize).translate().set_y(y);
    LytPane::at(child as usize)
        .translate()
        .set_z(f32::from_bits(zero));
    let out_x = cursor_row.unk_374();
    let out_y = cursor_row.unk_378();
    for corner in 0..4usize {
        let qx = if corner & 1 == 0 {
            platform::fsubs(-dx as f64, out_x as f64)
        } else {
            platform::fadds(dx as f64, out_x as f64)
        };
        let qy = if corner < 2 {
            platform::fadds(dy as f64, out_y as f64)
        } else {
            platform::fsubs(-dy as f64, out_y as f64)
        };
        let quad = SelectCursorRow4::at(record + corner * 4).unk_2f4() as usize;
        let quad_view = SelectCursorQuad::at(quad);
        quad_view.set_unk_2c(qx);
        quad_view.set_unk_30(qy);
        quad_view.set_unk_34(zero);
    }
    if cursor_row.unk_3a4() != 0 {
        let timer = cursor_row.unk_3a0().wrapping_sub(0x1A);
        cursor_row.set_unk_3a0(timer);
        let first_child = cursor_row.unk_2f0() as usize;
        let first_child_fields = UirSelectCursorFirstChild::at(first_child);
        first_child_fields.set_unk_b8(timer as u8);
        if (cursor_row.unk_3a0() as i32) < 0 {
            cursor_row.set_unk_3a0(0);
            cursor_row.set_unk_3a4(0);
            // observed: `r3`/`r4` are still `this`/`index` at the call site.
            platform::call2(W97_FUN_8010C780, this as u32, index as u32);
        }
    }
}

/// Initialises one record of the five-record layout controller.
///
/// Clears `+0x304`, copies the placement name from `source + 0xBC` into
/// `record + 0x305`, copies the source's transform words into
/// `+0x36C..+0x394`, splits the source's `+0xBA` byte into the axis/row pair
/// (`+0x39C` = byte mod 3, `+0x39D` = byte / 3), clears the depth words and
/// arms the `0xFF` timer. `mode == 0` also seeds all five records' `+0x150`
/// byte and the `+0xAE0` byte; otherwise only the current record's `+0x150`
/// byte is set to `0x98`.
///
/// # Original
/// - Ghidra: `FUN_8010C7F0` at `0x8010C7F0` (396 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8010c7f0_FUN_8010c7f0.c`
///
/// # Arguments
/// * `this` - layout controller base (`r3`); the records follow at `+0x144`.
/// * `source` - placement record (`r4`) holding the `+0xBC` name and the
///   `+0x4C..+0xA0` transform words.
/// * `index` - record index multiplied by `0x264`.
/// * `mode` - `0` seeds all five records, otherwise only `index`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One string copy, roughly twenty word/byte stores and one `0x802DCDBC`
/// register restore.
///
/// # Safety
/// Both pointers must be live; `source + 0xBC` must be a NUL-terminated name
/// that fits the `+0x305` field.
///
/// # Confidence
/// medium - every offset and store is literal; `(this, source)` comes from the
/// `0x802DCD70` register-save prologue, which Ghidra prints as a packed
/// `r3:r4` return (the convention documented in `src/audio/ax.rs`).
pub unsafe fn select_cursor_set_pane(this: usize, source: usize, index: usize, mode: i32) {
    let source_fields = UirSelectCursorSource::at(source);
    let select_cursor = DSelectCursor::at(this);
    let record = this + index * 0x264;
    let cursor_row = SelectCursorRow::at(record);
    cursor_row.set_unk_304(1);
    platform::call2(W92_FUN_802E1938, (record + 0x305) as u32, (source + 0xBC) as u32);
    cursor_row.set_unk_36c(f32::from_bits(source_fields.unk_4c()));
    cursor_row.set_unk_370(f32::from_bits(source_fields.unk_50()));
    let depth = platform::read_u32(W97_R2_5D78_ZERO);
    let f_84 = LytPane::at(source as usize).glb_mtx_00().to_bits();
    let f_98 = LytPane::at(source as usize).glb_mtx_11().to_bits();
    let f_a0 = LytPane::at(source as usize).glb_mtx_13().to_bits();
    cursor_row.set_unk_384(LytPane::at(source as usize).glb_mtx_03());
    cursor_row.set_unk_388(f32::from_bits(f_a0));
    cursor_row.set_unk_37c(f32::from_bits(f_84));
    cursor_row.set_unk_380(f32::from_bits(f_98));
    let cell = source_fields.unk_ba();
    cursor_row.set_unk_39c(cell % 3);
    cursor_row.set_unk_39d(cell / 3);
    cursor_row.set_unk_374(f32::from_bits(depth));
    cursor_row.set_unk_378(f32::from_bits(depth));
    cursor_row.set_unk_390(f32::from_bits(depth));
    cursor_row.set_unk_394(f32::from_bits(depth));
    cursor_row.set_unk_398(depth);
    cursor_row.set_unk_3a0(0xFF);
    cursor_row.set_unk_3a4(0);
    if mode == 0 {
        select_cursor.set_unk_150(0x93);
        select_cursor.set_unk_3b4(0x93);
        select_cursor.set_unk_618(0x93);
        select_cursor.set_unk_87c(0x93);
        select_cursor.set_unk_ae0(0x0E);
    } else {
        cursor_row.set_unk_150(0x98);
    }
}
